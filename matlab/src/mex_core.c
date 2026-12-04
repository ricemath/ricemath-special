/* MEX gateway of ricemath.special over the C library.
 * Calls: ricemath_special_mex('version'), ricemath_special_mex('functions'),
 * ricemath_special_mex(name, single_flag, arg1, ...). Arguments are real double arrays. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_special.h"
#include "ricemath_special_mex_table.h"

#define RM_FIRST_ARG 2

static const rm_entry *find_entry(const char *name)
{
    const rm_entry *found = NULL;
    for (size_t i = 0; i < (size_t)RM_TABLE_SIZE; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            found = &rm_table[i];
        }
    }
    return found;
}

static void raise_status(int32_t code, const rm_special_error_detail *detail)
{
    char id[64];
    char msg[192];
    (void)snprintf(id, sizeof(id), "ricemath:special:%.40s", rm_special_error_kind_name(code));
    if (detail->reason[0] != '\0') {
        (void)snprintf(msg, sizeof(msg), "%.127s (argument %.31s)", detail->reason, detail->field);
    } else {
        (void)snprintf(msg, sizeof(msg), "C library status %d", (int)code);
    }
    mexErrMsgIdAndTxt(id, "%s", msg);
}

static int is_real_double(const mxArray *a)
{
    return mxIsDouble(a) && !mxIsComplex(a) && !mxIsSparse(a);
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    int same = mxGetNumberOfDimensions(a) == mxGetNumberOfDimensions(b);
    for (mwSize k = 0; same && k < mxGetNumberOfDimensions(a); k++) {
        same = mxGetDimensions(a)[k] == mxGetDimensions(b)[k];
    }
    return same;
}

static int is_uint32_value(double v)
{
    return v >= 0.0 && v <= 4294967295.0 && (double)(uint32_t)v == v;
}

/* Returns the index of the array that gives the shape, or -1 on a size error. */
static int shape_source(const mxArray *const *args, int nargs)
{
    int source = 0;
    for (int k = 0; k < nargs; k++) {
        if (!is_real_double(args[k])) {
            return -1;
        }
        if (mxGetNumberOfElements(args[source]) == 1U) {
            source = k;
        }
    }
    for (int k = 0; k < nargs; k++) {
        if (mxGetNumberOfElements(args[k]) != 1U && !same_dims(args[k], args[source])) {
            return -1;
        }
    }
    return source;
}

static void run_function(const rm_entry *entry, int single, const mxArray *const *args,
                         mxArray **result)
{
    const int source = shape_source(args, entry->nargs);
    if (source < 0) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s",
                          "arguments must be real double arrays of one size or scalars");
        return;
    }
    const size_t count = mxGetNumberOfElements(args[source]);
    *result = mxCreateNumericArray(mxGetNumberOfDimensions(args[source]),
                                   mxGetDimensions(args[source]), mxDOUBLE_CLASS, mxREAL);
    double *out = mxGetPr(*result);
    for (size_t i = 0; i < count; i++) {
        double values[3] = {0.0, 0.0, 0.0};
        for (int k = 0; k < entry->nargs; k++) {
            const double *data = mxGetPr(args[k]);
            values[k] = (mxGetNumberOfElements(args[k]) == 1U) ? data[0] : data[i];
            if ((((entry->uint_mask >> k) & 1U) != 0U) && !is_uint32_value(values[k])) {
                mexErrMsgIdAndTxt("ricemath:special:invalid_input", "%s",
                                  "integer argument outside 0 to 4294967295");
                return;
            }
        }
        rm_special_error_detail detail;
        (void)memset(&detail, 0, sizeof(detail));
        const int32_t code = entry->call(values, single, &out[i], &detail);
        if (code != RM_SPECIAL_OK) {
            raise_status(code, &detail);
            return;
        }
    }
}

static mxArray *function_names(void)
{
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)RM_TABLE_SIZE);
    for (size_t i = 0; i < (size_t)RM_TABLE_SIZE; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    return cells;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, (mwSize)sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "usage: ricemath_special_mex(name, ...)");
        return;
    }
    if (nrhs == 1 && strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_special_version());
        return;
    }
    if (nrhs == 1 && strcmp(name, "functions") == 0) {
        plhs[0] = function_names();
        return;
    }
    const rm_entry *entry = find_entry(name);
    if (entry == NULL || nrhs != RM_FIRST_ARG + entry->nargs) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown function or wrong argument count");
        return;
    }
    run_function(entry, mxGetScalar(prhs[1]) > 0.5 ? 1 : 0, &prhs[RM_FIRST_ARG], &plhs[0]);
}
