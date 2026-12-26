/* MEX gateway of ricemath.special over the C library.
 * Calls: ricemath_special_mex('version'), ricemath_special_mex('functions'),
 * ricemath_special_mex(name, single_flag, arg1, ...). Arguments are real double arrays.
 * ricemath_special_mex('vector', name, single_flag, a, b) reaches the pointer-and-length exports. */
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

<<<<<<< HEAD
typedef int32_t (*rm_fill64)(double, double *, uint64_t, rm_special_error_detail *);
typedef int32_t (*rm_fill32)(float, float *, uint64_t, rm_special_error_detail *);
typedef int32_t (*rm_zeros64)(double *, uint64_t, rm_special_error_detail *);
typedef int32_t (*rm_zeros32)(float *, uint64_t, rm_special_error_detail *);

typedef struct rm_vector_entry {
    const char *name;
    rm_fill64 fill64;
    rm_fill32 fill32;
    rm_zeros64 zeros64;
    rm_zeros32 zeros32;
} rm_vector_entry;

/* Functions whose C export takes a pointer and a length: fills and zeros of the Bessel and
 * Airy families. */
static const rm_vector_entry rm_vectors[] = {
    {"bessel_j_fill", rm_special_bessel_j_fill, rm_special_bessel_j_fill_f32, NULL, NULL},
    {"bessel_y_fill", rm_special_bessel_y_fill, rm_special_bessel_y_fill_f32, NULL, NULL},
    {"bessel_i_fill", rm_special_bessel_i_fill, rm_special_bessel_i_fill_f32, NULL, NULL},
    {"bessel_ie_fill", rm_special_bessel_ie_fill, rm_special_bessel_ie_fill_f32, NULL, NULL},
    {"bessel_k_fill", rm_special_bessel_k_fill, rm_special_bessel_k_fill_f32, NULL, NULL},
    {"bessel_ke_fill", rm_special_bessel_ke_fill, rm_special_bessel_ke_fill_f32, NULL, NULL},
    {"airy_ai_zeros", NULL, NULL, rm_special_airy_ai_zeros, rm_special_airy_ai_zeros_f32},
    {"airy_aip_zeros", NULL, NULL, rm_special_airy_aip_zeros, rm_special_airy_aip_zeros_f32},
    {"airy_bi_zeros", NULL, NULL, rm_special_airy_bi_zeros, rm_special_airy_bi_zeros_f32},
    {"airy_bip_zeros", NULL, NULL, rm_special_airy_bip_zeros, rm_special_airy_bip_zeros_f32},
};

enum { RM_VECTOR_COUNT = (int)(sizeof(rm_vectors) / sizeof(rm_vectors[0])), RM_MAX_LENGTH = 16777216 };

static void vector_fail(mxArray **result, mxArray **error_detail, int32_t code,
                        const rm_special_error_detail *detail)
{
    mxDestroyArray(*result);
    *result = mxCreateDoubleMatrix(0, 0, mxREAL);
    mxDestroyArray(*error_detail);
    *error_detail = status_detail(code, detail);
}

/* ricemath_special_mex('vector', name, single, a, b): logsumexp and logsumexp_weighted take
 * the vectors a (and b); the fills take the argument a and the length b; the zeros take the
 * length a. The result is a row; logsumexp_weighted gives [value, sign]. */
static void run_logsumexp(int weighted, int single, const mxArray *x, const mxArray *w,
                          mxArray **result, mxArray **error_detail)
{
    const size_t count = mxGetNumberOfElements(x);
    if (!is_real_double(x) || (weighted != 0 && (!is_real_double(w) || mxGetNumberOfElements(w) != count))) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "inputs must be real double vectors of one size");
        return;
    }
    const size_t room = (count > 0U) ? count : 1U;
    const double *xs = mxGetPr(x);
    const double *ws = (weighted != 0) ? mxGetPr(w) : xs;
    double value = 0.0;
    double sign = 0.0;
    rm_special_error_detail detail;
    (void)memset(&detail, 0, sizeof(detail));
    int32_t code;
    if (single != 0) {
        float *xf = (float *)mxCalloc(room, sizeof(float));
        float *wf = (float *)mxCalloc(room, sizeof(float));
        float vf = 0.0F;
        float sf = 0.0F;
        for (size_t i = 0; i < count; i++) {
            xf[i] = (float)xs[i];
            wf[i] = (float)ws[i];
        }
        code = (weighted != 0) ? rm_special_logsumexp_weighted_f32(xf, wf, (uint64_t)count, &vf, &sf, &detail)
                               : rm_special_logsumexp_f32(xf, (uint64_t)count, &vf, &detail);
        value = (double)vf;
        sign = (double)sf;
        mxFree(xf);
        mxFree(wf);
    } else {
        code = (weighted != 0) ? rm_special_logsumexp_weighted(xs, ws, (uint64_t)count, &value, &sign, &detail)
                               : rm_special_logsumexp(xs, (uint64_t)count, &value, &detail);
    }
    if (code != RM_SPECIAL_OK) {
        vector_fail(result, error_detail, code, &detail);
        return;
    }
    mxArray *pair = mxCreateDoubleMatrix(1, 2, mxREAL);
    double *slots = mxGetPr(pair);
    slots[0] = value;
    slots[1] = sign;
    mxDestroyArray(*result);
    *result = pair;
}

static void run_fill(const rm_vector_entry *entry, int single, const mxArray *const *args,
                     mxArray **result, mxArray **error_detail)
{
    const int is_fill = entry->fill64 != NULL;
    const mxArray *length = is_fill ? args[1] : args[0];
    if ((is_fill && (!is_real_double(args[0]) || mxGetNumberOfElements(args[0]) != 1U)) ||
        !is_real_double(length) || mxGetNumberOfElements(length) != 1U) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "arguments must be real double scalars");
        return;
    }
    const double wanted = mxGetScalar(length);
    if (!is_uint32_value(wanted) || wanted > (double)RM_MAX_LENGTH) {
        mexErrMsgIdAndTxt("ricemath:special:invalid_input", "%s",
                          "invalid input len: an integer from 0 to 16777216");
        return;
    }
    const size_t count = (size_t)wanted;
    const double x = is_fill ? mxGetScalar(args[0]) : 0.0;
    mxArray *row = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
    double *out = mxGetPr(row);
    rm_special_error_detail detail;
    (void)memset(&detail, 0, sizeof(detail));
    int32_t code;
    if (single != 0) {
        float *buffer = (float *)mxCalloc((count > 0U) ? count : 1U, sizeof(float));
        code = is_fill ? entry->fill32((float)x, buffer, (uint64_t)count, &detail)
                       : entry->zeros32(buffer, (uint64_t)count, &detail);
        for (size_t i = 0; i < count; i++) {
            out[i] = (double)buffer[i];
        }
        mxFree(buffer);
    } else {
        code = is_fill ? entry->fill64(x, out, (uint64_t)count, &detail)
                       : entry->zeros64(out, (uint64_t)count, &detail);
    }
    if (code != RM_SPECIAL_OK) {
        mxDestroyArray(row);
        vector_fail(result, error_detail, code, &detail);
        return;
    }
    mxDestroyArray(*result);
    *result = row;
}

static void run_vector(const mxArray *const *args, mxArray **result, mxArray **error_detail)
{
    char name[64];
    if (!mxIsChar(args[0]) || mxGetString(args[0], name, (mwSize)sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "usage: ricemath_special_mex(vector, name, ...)");
        return;
    }
    const int single = mxGetScalar(args[1]) > 0.5 ? 1 : 0;
    if (strcmp(name, "logsumexp") == 0 || strcmp(name, "logsumexp_weighted") == 0) {
        run_logsumexp(strcmp(name, "logsumexp_weighted") == 0 ? 1 : 0, single, args[2], args[3],
                      result, error_detail);
        return;
    }
    for (int k = 0; k < RM_VECTOR_COUNT; k++) {
        if (strcmp(rm_vectors[k].name, name) == 0) {
            run_fill(&rm_vectors[k], single, &args[2], result, error_detail);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown function or wrong argument count");
=======
/* ricemath_special_mex('batch', name, x1, ...): one C call for the whole array. A scalar input is
 * used for every row. Gives the values (NaN for a bad row) and the status of each row. */
static void run_batch(int nargs, const mxArray *const *args, int nlhs, mxArray **plhs)
{
    mxArray **result = &plhs[0];
    mxArray *status_out = NULL;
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
    status_out = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                       mxINT32_CLASS, mxREAL);
    const double *inputs[2] = {NULL, NULL};
    double *wide[2] = {NULL, NULL};
    for (int k = 0; k < count; k++) {
        const mxArray *column = args[1 + k];
        if (mxGetNumberOfElements(column) == rows) {
            inputs[k] = mxGetPr(column);
        } else {
            wide[k] = (double *)mxMalloc((rows > 0U ? rows : 1U) * sizeof(double));
            for (size_t i = 0; i < rows; i++) {
                wide[k][i] = mxGetPr(column)[0];
            }
            inputs[k] = wide[k];
        }
    }
    double *const outputs[1] = {mxGetPr(*result)};
    const int32_t code = rm_special_call_batch(id, rows, (size_t)count, inputs, 1U, outputs,
                                               (int32_t *)mxGetData(status_out));
    for (int k = 0; k < count; k++) {
        mxFree(wide[k]);
    }
    if (code != RM_SPECIAL_OK) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "the bulk call failed");
        return;
    }
    if (nlhs > 1) {
        plhs[1] = status_out;
    } else {
        mxDestroyArray(status_out);
    }
>>>>>>> origin/dev-001
}

static mxArray *function_names(void)
{
    mxArray *cells = mxCreateCellMatrix(1, (mwSize)RM_TABLE_SIZE);
    for (size_t i = 0; i < (size_t)RM_TABLE_SIZE; i++) {
        mxSetCell(cells, (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    return cells;
}

/* The calls with five arguments that give a result and an error detail: 'uncertain' and 'vector'. */
static int run_detail_call(int nlhs, mxArray *plhs[], int nrhs, const mxArray *const *prhs, const char *name)
{
    const int is_vector = strcmp(name, "vector") == 0;
    if (nrhs != 5 || (!is_vector && strcmp(name, "uncertain") != 0)) {
        return 0;
    }
    mxArray *detail_out = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (is_vector) {
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        run_vector(&prhs[1], &plhs[0], &detail_out);
    } else {
        run_uncertain(&prhs[1], &plhs[0], &detail_out);
    }
    if (nlhs > 1) {
        plhs[1] = detail_out;
    } else {
        mxDestroyArray(detail_out);
    }
    return 1;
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
    if (run_detail_call(nlhs, plhs, nrhs, prhs, name) != 0) {
        return;
    }
    if (nrhs >= 3 && strcmp(name, "batch") == 0) {
        run_batch(nrhs - 1, &prhs[1], nlhs, plhs);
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
