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

static mxArray *status_detail(int32_t code, const rm_special_error_detail *detail)
{
    const char *fields[] = {"status", "kind_name", "field", "reason"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_special_error_kind_name(code)));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    return result;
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

static int is_int32_value(double v)
{
    return v >= -2147483648.0 && v <= 2147483647.0 && (double)(int32_t)v == v;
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
                         mxArray **result, mxArray **error_detail)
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
            if ((((entry->int_mask >> k) & 1U) != 0U) && !is_int32_value(values[k])) {
                mexErrMsgIdAndTxt("ricemath:special:invalid_input", "%s",
                                  "integer argument outside -2147483648 to 2147483647");
                return;
            }
        }
        rm_special_error_detail detail;
        (void)memset(&detail, 0, sizeof(detail));
        const int32_t code = entry->call(values, single, &out[i], &detail);
        if (code != RM_SPECIAL_OK) {
            mxDestroyArray(*result);
            *result = mxCreateDoubleMatrix(0, 0, mxREAL);
            mxDestroyArray(*error_detail);
            *error_detail = status_detail(code, &detail);
            return;
        }
    }
}

static const rm_uentry *find_uentry(const char *name)
{
    const rm_uentry *found = NULL;
    for (size_t i = 0; i < (size_t)RM_UTABLE_SIZE; i++) {
        if (strcmp(rm_utable[i].name, name) == 0) {
            found = &rm_utable[i];
        }
    }
    return found;
}

/* Result of a measured call: a struct with value, std_dev, gradient, note and names. */
static mxArray *uncertain_result(const rm_uentry *entry, const rm_uresult *r)
{
    const char *fields[] = {"value", "std_dev", "gradient", "note", "names"};
    const size_t total = (size_t)entry->nlead + (size_t)entry->count;
    mxArray *result = mxCreateStructMatrix(1, 1, 5, fields);
    mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)total, mxREAL);
    double *slope = mxGetPr(gradient);
    for (size_t i = 0; i < (size_t)entry->count; i++) {
        slope[(size_t)entry->nlead + i] = r->grad[i];
    }
    mxSetField(result, 0, "value", mxCreateDoubleScalar(r->value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(r->sd));
    mxSetField(result, 0, "gradient", gradient);
    mxSetField(result, 0, "note", mxCreateDoubleScalar((double)r->note));
    const char *names = entry->names;
    for (int k = 0; k < entry->nlead && names != NULL; k++) {
        names = strchr(names, ',');
        names = (names == NULL) ? NULL : &names[1];
    }
    mxSetField(result, 0, "names", mxCreateString((names == NULL) ? "" : names));
    return result;
}

/* ricemath_special_mex('uncertain', name, single, values, deviations): scalar inputs in the
 * plain argument order; the leading integer or count inputs are exact. */
static void run_uncertain(const mxArray *const *args, mxArray **result, mxArray **error_detail)
{
    char name[64];
    if (!mxIsChar(args[0]) || mxGetString(args[0], name, (mwSize)sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "usage: ricemath_special_mex(uncertain, name, ...)");
        return;
    }
    const rm_uentry *entry = find_uentry(name);
    const size_t total = (entry == NULL) ? 0U : (size_t)entry->nlead + (size_t)entry->count;
    if (entry == NULL || !is_real_double(args[2]) || !is_real_double(args[3]) ||
        mxGetNumberOfElements(args[2]) != total || mxGetNumberOfElements(args[3]) != total) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown function or wrong argument count");
        return;
    }
    const double *values = mxGetPr(args[2]);
    const double *spread = mxGetPr(args[3]);
    for (int k = 0; k < entry->nlead; k++) {
        if (spread[k] != 0.0) {
            mexErrMsgIdAndTxt("ricemath:special:invalid_input", "%s",
                              "invalid input std_dev: a count or integer order must be exact (std_dev 0)");
            return;
        }
        if ((((entry->uint_mask >> k) & 1U) != 0U) && !is_uint32_value(values[k])) {
            mexErrMsgIdAndTxt("ricemath:special:invalid_input", "%s",
                              "integer argument outside 0 to 4294967295");
            return;
        }
    }
    rm_uresult r;
    rm_special_error_detail detail;
    (void)memset(&r, 0, sizeof(r));
    (void)memset(&detail, 0, sizeof(detail));
    const int single = mxGetScalar(args[1]) > 0.5 ? 1 : 0;
    const int32_t code =
        entry->call(values, &values[entry->nlead], &spread[entry->nlead], single, &r, &detail);
    if (code != RM_SPECIAL_OK) {
        mxDestroyArray(*error_detail);
        *error_detail = status_detail(code, &detail);
        *result = mxCreateDoubleMatrix(0, 0, mxREAL);
        return;
    }
    *result = uncertain_result(entry, &r);
}

/* ricemath_special_mex('batch', name, x1, ...): one C call for the whole array. A scalar input is
 * used for every row. Gives the values (NaN for a bad row) and the status of each row. */
static void run_batch(int nargs, const mxArray *const *args, mxArray **result, mxArray **status_out)
{
    char name[64];
    int32_t id = 0;
    if (nargs < 2 || !mxIsChar(args[0]) || mxGetString(args[0], name, (mwSize)sizeof(name)) != 0 ||
        rm_special_function_id(name, &id) != 0 ||
        rm_special_function_arity(id) != (int32_t)(nargs - 1) || nargs > 3) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown bulk function or wrong column count");
        return;
    }
    const int count = nargs - 1;
    const int source = shape_source(&args[1], count);
    if (source < 0) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s",
                          "arguments must be real double arrays of one size or scalars");
        return;
    }
    const mxArray *shape = args[1 + source];
    const size_t rows = mxGetNumberOfElements(shape);
    *result = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                   mxDOUBLE_CLASS, mxREAL);
    *status_out = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                       mxINT32_CLASS, mxREAL);
    const double *inputs[2] = {NULL, NULL};
    for (int k = 0; k < count; k++) {
        const mxArray *column = args[1 + k];
        if (mxGetNumberOfElements(column) == rows) {
            inputs[k] = mxGetPr(column);
        } else {
            double *wide = (double *)mxMalloc((rows > 0U ? rows : 1U) * sizeof(double));
            for (size_t i = 0; i < rows; i++) {
                wide[i] = mxGetPr(column)[0];
            }
            inputs[k] = wide;
        }
    }
    double *const outputs[1] = {mxGetPr(*result)};
    const int32_t code = rm_special_call_batch(id, rows, (size_t)count, inputs, 1U, outputs,
                                               (int32_t *)mxGetData(*status_out));
    for (int k = 0; k < count; k++) {
        if (inputs[k] != mxGetPr(args[1 + k])) {
            mxFree((void *)inputs[k]);
        }
    }
    if (code != RM_SPECIAL_OK) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "the bulk call failed");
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
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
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
    if (nrhs == 5 && strcmp(name, "uncertain") == 0) {
        mxArray *detail_out = mxCreateDoubleMatrix(0, 0, mxREAL);
        run_uncertain(&prhs[1], &plhs[0], &detail_out);
        if (nlhs > 1) {
            plhs[1] = detail_out;
        } else {
            mxDestroyArray(detail_out);
        }
        return;
    }
    if (nrhs >= 3 && strcmp(name, "batch") == 0) {
        mxArray *status_out = mxCreateDoubleMatrix(0, 0, mxREAL);
        run_batch(nrhs - 1, &prhs[1], &plhs[0], &status_out);
        if (nlhs > 1) {
            plhs[1] = status_out;
        } else {
            mxDestroyArray(status_out);
        }
        return;
    }
    const rm_entry *entry = find_entry(name);
    if (entry == NULL || nrhs != RM_FIRST_ARG + entry->nargs) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown function or wrong argument count");
        return;
    }
    mxArray *error_detail = mxCreateDoubleMatrix(0, 0, mxREAL);
    run_function(entry, mxGetScalar(prhs[1]) > 0.5 ? 1 : 0, &prhs[RM_FIRST_ARG], &plhs[0], &error_detail);
    if (nlhs > 1) {
        plhs[1] = error_detail;
    } else {
        mxDestroyArray(error_detail);
    }
}
