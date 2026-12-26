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
}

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
}

/* Bulk statistics. The numbers are calculated by the C library; this part moves the fields of a
 * MATLAB struct to the C structure and back. The struct has the named fields summary, limits,
 * histogram, groups and group_ids, and a state with the raw summaries. */
#define RM_MAX_LIMITS 16U
#define RM_MAX_BINS 256U

typedef struct {
    rm_special_bulk_stats s;
    rm_special_summary sum;
    rm_special_limit limits[RM_MAX_LIMITS];
    uint64_t bins[RM_MAX_BINS];
    int has_sum;
    uint32_t *ids;
} stats_ctx;

static mxArray *summary_struct(const rm_special_summary *s)
{
    const char *fields[] = {"count", "failed", "mean", "std_dev", "min_row", "min", "max_row", "max"};
    rm_special_summary_values v;
    (void)rm_special_summary_values_get(s, &v);
    mxArray *r = mxCreateStructMatrix(1, 1, 8, fields);
    mxSetField(r, 0, "count", mxCreateDoubleScalar((double)v.count));
    mxSetField(r, 0, "failed", mxCreateDoubleScalar((double)v.failed));
    mxSetField(r, 0, "mean", mxCreateDoubleScalar(v.mean));
    mxSetField(r, 0, "std_dev", mxCreateDoubleScalar(v.std_dev));
    mxSetField(r, 0, "min_row", mxCreateDoubleScalar((double)v.min_row));
    mxSetField(r, 0, "min", mxCreateDoubleScalar(v.min));
    mxSetField(r, 0, "max_row", mxCreateDoubleScalar((double)v.max_row));
    mxSetField(r, 0, "max", mxCreateDoubleScalar(v.max));
    return r;
}

static mxArray *raw_bytes(const void *data, size_t n)
{
    mxArray *a = mxCreateNumericMatrix(1, (mwSize)n, mxUINT8_CLASS, mxREAL);
    if (n > 0U) {
        memcpy(mxGetData(a), data, n);
    }
    return a;
}

static double scalar_field(const mxArray *s, const char *name)
{
    const mxArray *f = mxGetField(s, 0, name);
    return f != NULL && mxGetNumberOfElements(f) == 1U ? mxGetScalar(f) : 0.0;
}

static int load_limits(const mxArray *obj, stats_ctx *c)
{
    const mxArray *lim = mxGetField(obj, 0, "limits");
    if (lim == NULL || mxGetNumberOfElements(lim) == 0U) {
        return 1;
    }
    const size_t n = mxGetM(lim);
    if (n > RM_MAX_LIMITS || mxGetN(lim) != 3U) {
        return 0;
    }
    const double *p = mxGetPr(lim);
    for (size_t i = 0; i < n; i++) {
        c->limits[i].limit = p[i];
        c->limits[i].below = (uint64_t)p[n + i];
        c->limits[i].at_or_above = (uint64_t)p[2U * n + i];
    }
    c->s.n_limits = n;
    c->s.limits = c->limits;
    return 1;
}

static int load_histogram(const mxArray *obj, stats_ctx *c)
{
    const mxArray *hist = mxGetField(obj, 0, "histogram");
    const mxArray *counts = hist != NULL && mxIsStruct(hist) ? mxGetField(hist, 0, "counts") : NULL;
    if (counts == NULL) {
        return 1;
    }
    const size_t n = mxGetNumberOfElements(counts);
    if (n > RM_MAX_BINS) {
        return 0;
    }
    for (size_t i = 0; i < n; i++) {
        c->bins[i] = (uint64_t)mxGetPr(counts)[i];
    }
    c->s.n_bins = n;
    c->s.bin_counts = c->bins;
    c->s.hist_low = scalar_field(hist, "low");
    c->s.hist_high = scalar_field(hist, "high");
    c->s.hist_below = (uint64_t)scalar_field(hist, "below");
    c->s.hist_above = (uint64_t)scalar_field(hist, "above");
    return 1;
}

static int load_ids(const mxArray *obj, stats_ctx *c)
{
    const mxArray *ids = mxGetField(obj, 0, "group_ids");
    if (ids == NULL || mxGetNumberOfElements(ids) == 0U) {
        return 1;
    }
    const size_t n = mxGetNumberOfElements(ids);
    c->ids = (uint32_t *)mxMalloc(n * sizeof(uint32_t));
    for (size_t i = 0; i < n; i++) {
        const double v = mxGetPr(ids)[i];
        if (!is_uint32_value(v)) {
            return 0;
        }
        c->ids[i] = (uint32_t)v;
    }
    c->s.n_group_ids = n;
    c->s.group_ids = c->ids;
    return 1;
}

static void load_state(const mxArray *state, stats_ctx *c)
{
    const mxArray *sraw = state != NULL ? mxGetField(state, 0, "summary") : NULL;
    if (sraw != NULL && mxGetNumberOfElements(sraw) == sizeof c->sum) {
        memcpy(&c->sum, mxGetData(sraw), sizeof c->sum);
        c->s.summary = &c->sum;
        c->has_sum = 1;
    }
    const mxArray *graw = state != NULL ? mxGetField(state, 0, "groups") : NULL;
    if (graw != NULL && mxGetNumberOfElements(graw) > 0U) {
        const size_t n = mxGetNumberOfElements(graw) / sizeof(rm_special_summary);
        rm_special_summary *g = (rm_special_summary *)mxMalloc(n * sizeof *g);
        memcpy(g, mxGetData(graw), n * sizeof *g);
        c->s.n_groups = n;
        c->s.groups = g;
    }
}

/* Copies the state of the MATLAB struct into C memory. Returns 0 when the struct is bad. */
static int stats_load(const mxArray *obj, stats_ctx *c)
{
    memset(c, 0, sizeof *c);
    c->s.size = sizeof(rm_special_bulk_stats);
    if (!mxIsStruct(obj) || mxGetNumberOfElements(obj) != 1U) {
        return 0;
    }
    load_state(mxGetField(obj, 0, "state"), c);
    return load_limits(obj, c) && load_histogram(obj, c) && load_ids(obj, c);
}

static void stats_free(stats_ctx *c)
{
    mxFree(c->s.groups);
    mxFree(c->ids);
    c->s.groups = NULL;
    c->ids = NULL;
}

/* Makes a new MATLAB struct from the C memory, with the group numbers of `old` (or none). */
static mxArray *stats_store(const stats_ctx *c, const mxArray *old)
{
    const char *fields[] = {"summary", "limits", "histogram", "groups", "group_ids", "state"};
    mxArray *r = mxCreateStructMatrix(1, 1, 6, fields);
    const char *sfields[] = {"summary", "groups"};
    mxArray *st = mxCreateStructMatrix(1, 1, 2, sfields);
    mxSetField(st, 0, "summary", raw_bytes(&c->sum, c->has_sum ? sizeof c->sum : 0U));
    mxSetField(st, 0, "groups", raw_bytes(c->s.groups, c->s.n_groups * sizeof(rm_special_summary)));
    mxSetField(r, 0, "state", st);
    mxSetField(r, 0, "summary", c->has_sum ? summary_struct(&c->sum) : mxCreateDoubleMatrix(0, 0, mxREAL));
    const size_t nl = c->s.n_limits;
    mxArray *m = mxCreateDoubleMatrix((mwSize)nl, nl > 0U ? 3 : 0, mxREAL);
    for (size_t i = 0; i < nl; i++) {
        mxGetPr(m)[i] = c->s.limits[i].limit;
        mxGetPr(m)[nl + i] = (double)c->s.limits[i].below;
        mxGetPr(m)[2U * nl + i] = (double)c->s.limits[i].at_or_above;
    }
    mxSetField(r, 0, "limits", m);
    mxArray *h = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (c->s.n_bins > 0U) {
        const char *hn[] = {"low", "high", "counts", "below", "above"};
        h = mxCreateStructMatrix(1, 1, 5, hn);
        mxArray *counts = mxCreateDoubleMatrix(1, (mwSize)c->s.n_bins, mxREAL);
        for (size_t i = 0; i < c->s.n_bins; i++) {
            mxGetPr(counts)[i] = (double)c->s.bin_counts[i];
        }
        mxSetField(h, 0, "low", mxCreateDoubleScalar(c->s.hist_low));
        mxSetField(h, 0, "high", mxCreateDoubleScalar(c->s.hist_high));
        mxSetField(h, 0, "counts", counts);
        mxSetField(h, 0, "below", mxCreateDoubleScalar((double)c->s.hist_below));
        mxSetField(h, 0, "above", mxCreateDoubleScalar((double)c->s.hist_above));
    }
    mxSetField(r, 0, "histogram", h);
    const char *gf[] = {"count", "failed", "mean", "std_dev", "min_row", "min", "max_row", "max"};
    mxArray *g = mxCreateStructMatrix(1, (mwSize)c->s.n_groups, 8, gf);
    for (size_t i = 0; i < c->s.n_groups; i++) {
        mxArray *one = summary_struct(&c->s.groups[i]);
        for (int k = 0; k < 8; k++) {
            mxSetField(g, (mwIndex)i, gf[k], mxDuplicateArray(mxGetField(one, 0, gf[k])));
        }
        mxDestroyArray(one);
    }
    mxSetField(r, 0, "groups", g);
    const mxArray *ids = old != NULL ? mxGetField(old, 0, "group_ids") : NULL;
    mxSetField(r, 0, "group_ids", ids != NULL ? mxDuplicateArray(ids) : mxCreateDoubleMatrix(0, 0, mxREAL));
    return r;
}

/* ricemath_special_mex('stats_new', summary, limits, histogram, group_ids): empty statistics. */
static void run_stats_new(const mxArray *const *args, mxArray **result)
{
    stats_ctx *c = (stats_ctx *)mxCalloc(1, sizeof *c);
    c->s.size = sizeof(rm_special_bulk_stats);
    if (mxGetScalar(args[0]) > 0.5) {
        (void)rm_special_summary_init(&c->sum, 1U);
        c->has_sum = 1;
    }
    const size_t nl = mxGetNumberOfElements(args[1]);
    if (nl > RM_MAX_LIMITS) {
        mxFree(c);
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "at most 16 limits");
        return;
    }
    for (size_t i = 0; i < nl; i++) {
        c->limits[i].limit = mxGetPr(args[1])[i];
    }
    c->s.n_limits = nl;
    c->s.limits = c->limits;
    if (mxGetNumberOfElements(args[2]) == 3U) {
        const double *hp = mxGetPr(args[2]);
        if (!(hp[2] >= 1.0 && hp[2] <= 256.0) || !(hp[0] < hp[1])) {
            mxFree(c);
            mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "histogram needs low < high and 1 to 256 bins");
            return;
        }
        c->s.n_bins = (size_t)hp[2];
        c->s.hist_low = hp[0];
        c->s.hist_high = hp[1];
        c->s.bin_counts = c->bins;
    }
    double top = -1.0;
    for (size_t i = 0; i < mxGetNumberOfElements(args[3]); i++) {
        const double v = mxGetPr(args[3])[i];
        if (!is_uint32_value(v)) {
            mxFree(c);
            mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "a group number must be a whole number of 0 or more");
            return;
        }
        top = v > top ? v : top;
    }
    if (top >= 0.0) {
        const size_t n = (size_t)top + 1U;
        c->s.groups = (rm_special_summary *)mxMalloc(n * sizeof(rm_special_summary));
        (void)rm_special_summary_init(c->s.groups, n);
        c->s.n_groups = n;
    }
    *result = stats_store(c, NULL);
    mxSetField(*result, 0, "group_ids", mxDuplicateArray(args[3]));
    stats_free(c);
    mxFree(c);
}

/* ricemath_special_mex('stats_merge', a, b): a new struct with the counts of both. */
static void run_stats_merge(const mxArray *const *args, mxArray **result)
{
    stats_ctx *x = (stats_ctx *)mxMalloc(sizeof *x);
    stats_ctx *y = (stats_ctx *)mxMalloc(sizeof *y);
    const int ok = stats_load(args[0], x) && stats_load(args[1], y);
    const int32_t code = ok ? rm_special_bulk_stats_merge(&x->s, &y->s) : RM_SPECIAL_INVALID_INPUT;
    if (code == RM_SPECIAL_OK) {
        *result = stats_store(x, args[0]);
    }
    stats_free(x);
    stats_free(y);
    mxFree(x);
    mxFree(y);
    if (code != RM_SPECIAL_OK) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "the statistics have different parts and cannot be merged");
    }
}

static void widen_columns(const mxArray *const *cols, int count, size_t rows, const double **inputs,
                          double **wide)
{
    for (int k = 0; k < count; k++) {
        if (mxGetNumberOfElements(cols[k]) == rows) {
            inputs[k] = mxGetPr(cols[k]);
            continue;
        }
        wide[k] = (double *)mxMalloc((rows > 0U ? rows : 1U) * sizeof(double));
        for (size_t i = 0; i < rows; i++) {
            wide[k][i] = mxGetPr(cols[k])[0];
        }
        inputs[k] = wide[k];
    }
}

static mxArray *finish_values(mxArray *y, const mxArray *status, size_t rows, int values)
{
    if (!values) {
        mxDestroyArray(y);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    for (size_t i = 0; i < rows; i++) {
        if (((const int32_t *)mxGetData(status))[i] != 0) {
            mxGetPr(y)[i] = mxGetNaN();
        }
    }
    return y;
}

/* ricemath_special_mex('stats_batch', name, first_row, values, stats, x1, ...): the bulk call
 * with statistics. Gives the values, the status and the new statistics. */
static void run_stats_batch(int nargs, const mxArray *const *args, mxArray **plhs)
{
    char name[64];
    int32_t id = 0;
    if (nargs < 5 || nargs > 6 || !mxIsChar(args[0]) ||
        mxGetString(args[0], name, (mwSize)sizeof(name)) != 0 || rm_special_function_id(name, &id) != 0 ||
        rm_special_function_arity(id) != (int32_t)(nargs - 4)) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "unknown bulk function or wrong column count");
        return;
    }
    const int count = nargs - 4;
    const int source = shape_source(&args[4], count);
    const double first = mxGetScalar(args[1]);
    if (source < 0 || !(first >= 0.0)) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "bad columns or a negative first row");
        return;
    }
    const mxArray *shape = args[4 + source];
    const size_t rows = mxGetNumberOfElements(shape);
    const int values = mxGetScalar(args[2]) > 0.5;
    stats_ctx *c = (stats_ctx *)mxMalloc(sizeof *c);
    if (!stats_load(args[3], c)) {
        stats_free(c);
        mxFree(c);
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "bad statistics");
        return;
    }
    mxArray *y = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxDOUBLE_CLASS, mxREAL);
    mxArray *status = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), mxINT32_CLASS, mxREAL);
    const double *inputs[2] = {NULL, NULL};
    double *wide[2] = {NULL, NULL};
    widen_columns(&args[4], count, rows, inputs, wide);
    const int32_t code = rm_special_call_batch_stats(id, rows, (uint64_t)first, (size_t)count, inputs,
                                                     values ? mxGetPr(y) : NULL, (int32_t *)mxGetData(status), &c->s);
    for (int k = 0; k < count; k++) {
        mxFree(wide[k]);
    }
    if (code != RM_SPECIAL_OK) {
        stats_free(c);
        mxFree(c);
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "the bulk call failed");
        return;
    }
    y = finish_values(y, status, rows, values);
    plhs[0] = y;
    plhs[1] = status;
    plhs[2] = stats_store(c, args[3]);
    stats_free(c);
    mxFree(c);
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

/* The calls on the statistics: 'stats_new', 'stats_merge' and 'stats_batch'. */
static int run_stats_call(int nlhs, mxArray *plhs[], int nrhs, const mxArray *const *prhs, const char *name)
{
    if (nrhs == 5 && strcmp(name, "stats_new") == 0) {
        run_stats_new(&prhs[1], &plhs[0]);
        return 1;
    }
    if (nrhs == 3 && strcmp(name, "stats_merge") == 0) {
        run_stats_merge(&prhs[1], &plhs[0]);
        return 1;
    }
    if (nlhs == 3 && nrhs >= 6 && strcmp(name, "stats_batch") == 0) {
        run_stats_batch(nrhs - 1, &prhs[1], plhs);
        return 1;
    }
    return 0;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 3 || nrhs < 1 || !mxIsChar(prhs[0]) ||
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
    if (run_stats_call(nlhs, plhs, nrhs, prhs, name) != 0) {
        return;
    }
    if (nlhs > 2) {
        mexErrMsgIdAndTxt("ricemath:special:usage", "%s", "too many outputs");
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
