/* Tests of rm_special_call_batch_stats. One scenario for each argument; prints "<name> ok". */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_special.h"

#define N 1000
#define TOL 1e-12

static int fail(const char *what) {
    printf("FAIL %s\n", what);
    return 1;
}

static int near(double a, double b) {
    return fabs(a - b) <= TOL * (1.0 + fabs(b));
}

static void column(double *x, size_t n, int all_failed) {
    size_t i;
    for (i = 0; i < n; i++) {
        x[i] = all_failed || i % 13 == 7 ? (double)NAN : (double)(i % 97) * 0.05 - 2.0;
    }
}

static int erf_id(void) {
    int32_t id = -1;
    if (rm_special_function_id("erf", &id) != 0) {
        exit(2);
    }
    return id;
}

/* The second pass: the plain bulk call, then sums over the stored results. */
typedef struct {
    uint64_t count;
    uint64_t failed;
    uint64_t min_row;
    uint64_t max_row;
    double mean;
    double sd;
    double min;
    double max;
} pass_t;

static int usable(const double *res, const int32_t *st, size_t i) {
    return st[i] == 0 && isfinite(res[i]);
}

static void scan_extremes(const double *res, const int32_t *st, size_t n, size_t first,
                          pass_t *p) {
    size_t i;
    for (i = 0; i < n; i++) {
        if (!usable(res, st, i)) {
            p->failed++;
            continue;
        }
        p->count++;
        if (p->count == 1 || res[i] < p->min) {
            p->min = res[i];
            p->min_row = first + i;
        }
        if (p->count == 1 || res[i] > p->max) {
            p->max = res[i];
            p->max_row = first + i;
        }
    }
}

static double sum_mean(const double *res, const int32_t *st, size_t n, uint64_t count) {
    size_t i;
    double m = 0.0;
    for (i = 0; i < n; i++) {
        if (usable(res, st, i)) {
            m += res[i] / (double)count;
        }
    }
    return m;
}

static double sum_sq(const double *res, const int32_t *st, size_t n, double mean) {
    size_t i;
    double m2 = 0.0;
    for (i = 0; i < n; i++) {
        if (usable(res, st, i)) {
            m2 += (res[i] - mean) * (res[i] - mean);
        }
    }
    return m2;
}

static int same_bits(const double *a, const double *b, size_t n) {
    size_t i;
    for (i = 0; i < n; i++) {
        uint64_t ua;
        uint64_t ub;
        memcpy(&ua, a + i, sizeof ua);
        memcpy(&ub, b + i, sizeof ub);
        if (ua != ub) {
            return 0;
        }
    }
    return 1;
}

static void second_pass(const double *x, size_t n, size_t first, double *res, pass_t *p) {
    const double *cols[1];
    int32_t *st = calloc(n ? n : 1, sizeof(int32_t));
    cols[0] = x;
    {
        double *outs[1];
        outs[0] = res;
        if (n > 0 && rm_special_call_batch(erf_id(), n, 1, cols, 1, outs, st) != 0) {
            exit(2);
        }
    }
    memset(p, 0, sizeof *p);
    scan_extremes(res, st, n, first, p);
    p->mean = sum_mean(res, st, n, p->count);
    p->sd = p->count > 1 ? sqrt(sum_sq(res, st, n, p->mean) / (double)(p->count - 1)) : (double)NAN;
    if (p->count == 0) {
        p->mean = NAN;
    }
    free(st);
}

static int same_values(const rm_special_summary *s, const pass_t *p) {
    rm_special_summary_values v;
    if (rm_special_summary_values_get(s, &v) != 0) {
        return 0;
    }
    if (v.count != p->count || v.failed != p->failed) {
        return 0;
    }
    if (p->count == 0) {
        return isnan(v.mean) && isnan(v.min);
    }
    if (v.min_row != p->min_row || v.max_row != p->max_row || v.min != p->min ||
        v.max != p->max || !near(v.mean, p->mean)) {
        return 0;
    }
    return p->count < 2 ? isnan(v.std_dev) : near(v.std_dev, p->sd);
}

static void new_stats(rm_special_bulk_stats *st) {
    memset(st, 0, sizeof *st);
    st->size = sizeof *st;
}

static int summary_case(size_t n, int all_failed) {
    double x[N];
    double res[N] = {0.0};
    const double *cols[1];
    rm_special_summary s;
    rm_special_bulk_stats st;
    pass_t p;
    column(x, n, all_failed);
    second_pass(x, n, 0, res, &p);
    rm_special_summary_init(&s, 1);
    new_stats(&st);
    st.summary = &s;
    cols[0] = x;
    if (rm_special_call_batch_stats(erf_id(), n, 0, 1, cols, NULL, NULL, &st) != 0) {
        return 0;
    }
    return same_values(&s, &p);
}

static int scenario_summary(void) {
    if (!summary_case(N, 0)) {
        return fail("partly failed");
    }
    if (!summary_case(N, 1)) {
        return fail("all failed");
    }
    if (!summary_case(0, 0)) {
        return fail("zero rows");
    }
    return 0;
}

static int scenario_null(void) {
    double x[N];
    double a[N];
    double b[N];
    int32_t sa[N];
    int32_t sb[N];
    const double *cols[1];
    double *outs[1];
    column(x, N, 0);
    cols[0] = x;
    outs[0] = a;
    if (rm_special_call_batch(erf_id(), N, 1, cols, 1, outs, sa) != 0) {
        return fail("plain");
    }
    if (rm_special_call_batch_stats(erf_id(), N, 0, 1, cols, b, sb, NULL) != 0) {
        return fail("null");
    }
    if (!same_bits(a, b, N) || memcmp(sa, sb, sizeof sa) != 0) {
        return fail("bits");
    }
    return 0;
}

static int scenario_size(void) {
    struct {
        rm_special_bulk_stats st;
        unsigned char guard[32];
    } box;
    unsigned char before[sizeof box];
    const double x[4] = {0.0, 0.5, 1.0, 2.0};
    double out[4] = {7.0, 7.0, 7.0, 7.0};
    const double *cols[1];
    size_t sizes[3];
    size_t k;
    cols[0] = x;
    sizes[0] = sizeof(rm_special_bulk_stats) - 1;
    sizes[1] = sizeof(rm_special_bulk_stats) + 8;
    sizes[2] = 0;
    for (k = 0; k < 3; k++) {
        memset(&box, 0xA5, sizeof box);
        box.st.size = sizes[k];
        box.st.summary = NULL;
        memcpy(before, &box, sizeof box);
        if (rm_special_call_batch_stats(erf_id(), 4, 0, 1, cols, out, NULL, &box.st) != 1) {
            return fail("size not refused");
        }
        if (memcmp(before, (const unsigned char *)&box, sizeof box) != 0 || box.guard[31] != 0xA5 || out[0] != 7.0 || out[3] != 7.0) {
            return fail("something written");
        }
    }
    return 0;
}

static int scenario_chunks(void) {
    double x[N];
    double res[N] = {0.0};
    const double *cols[1];
    rm_special_summary s;
    rm_special_bulk_stats st;
    pass_t p;
    const size_t cuts[4] = {0, 137, 640, N};
    size_t k;
    column(x, N, 0);
    x[501] = 3.0; /* the one largest result, in the second chunk */
    second_pass(x, N, 0, res, &p);
    rm_special_summary_init(&s, 1);
    new_stats(&st);
    st.summary = &s;
    for (k = 0; k < 3; k++) {
        cols[0] = x + cuts[k];
        if (rm_special_call_batch_stats(erf_id(), cuts[k + 1] - cuts[k], cuts[k], 1, cols, NULL,
                                        NULL, &st) != 0) {
            return fail("chunk call");
        }
    }
    if (!same_values(&s, &p)) {
        return fail("chunks differ from the whole");
    }
    {
        rm_special_summary_values v;
        rm_special_summary_values_get(&s, &v);
        if (v.max_row != p.max_row || v.min_row != p.min_row) {
            return fail("row");
        }
    }
    return 0;
}

#define NB 8
typedef struct {
    rm_special_summary sum;
    rm_special_summary groups[3];
    rm_special_limit lim[2];
    uint64_t bins[NB];
    rm_special_bulk_stats st;
} part_t;

static void part_init(part_t *q, const uint32_t *ids, size_t n_ids) {
    memset(q, 0, sizeof *q);
    rm_special_summary_init(&q->sum, 1);
    rm_special_summary_init(q->groups, 3);
    q->lim[0].limit = 0.0;
    q->lim[1].limit = 0.5;
    q->st.size = sizeof q->st;
    q->st.summary = &q->sum;
    q->st.n_limits = 2;
    q->st.limits = q->lim;
    q->st.n_bins = NB;
    q->st.hist_low = -1.0;
    q->st.hist_high = 1.0;
    q->st.bin_counts = q->bins;
    q->st.n_groups = 3;
    q->st.groups = q->groups;
    q->st.n_group_ids = n_ids;
    q->st.group_ids = ids;
}

static int call_part(part_t *q, const double *x, size_t from, size_t to) {
    const double *cols[1];
    cols[0] = x + from;
    return rm_special_call_batch_stats(erf_id(), to - from, from, 1, cols, NULL, NULL, &q->st);
}

static int scenario_merge(void) {
    double x[N];
    double res[N] = {0.0};
    uint32_t ids[N];
    part_t a;
    part_t b;
    part_t w;
    pass_t p;
    size_t i;
    column(x, N, 0);
    for (i = 0; i < N; i++) {
        ids[i] = (uint32_t)(i % 3);
    }
    second_pass(x, N, 0, res, &p);
    part_init(&a, ids, N);
    part_init(&b, ids, N);
    part_init(&w, ids, N);
    if (call_part(&a, x, 0, 400) || call_part(&b, x, 400, N) || call_part(&w, x, 0, N)) {
        return fail("calls");
    }
    if (rm_special_bulk_stats_merge(&a.st, &b.st) != 0) {
        return fail("merge");
    }
    {
        rm_special_summary_values va;
        rm_special_summary_values vw;
        rm_special_summary_values_get(&a.sum, &va);
        rm_special_summary_values_get(&w.sum, &vw);
        if (va.count != vw.count || va.failed != vw.failed || va.min != vw.min ||
            va.max != vw.max || va.min_row != vw.min_row || va.max_row != vw.max_row) {
            return fail("exact parts");
        }
        if (!near(va.mean, vw.mean) || !near(va.std_dev, vw.std_dev)) {
            return fail("mean sd");
        }
    }
    if (!same_values(&a.sum, &p)) {
        return fail("against second pass");
    }
    if (memcmp(a.bins, w.bins, sizeof a.bins) != 0 || a.st.hist_below != w.st.hist_below ||
        a.st.hist_above != w.st.hist_above || a.lim[0].below != w.lim[0].below ||
        a.lim[1].at_or_above != w.lim[1].at_or_above) {
        return fail("counts");
    }
    /* A merge with other limits changes nothing and is refused. */
    b.lim[0].limit = 9.0;
    if (rm_special_bulk_stats_merge(&a.st, &b.st) != 1) {
        return fail("limit mismatch");
    }
    return 0;
}

static int check_groups(const part_t *q, const double *x, const uint32_t *ids) {
    size_t g;
    size_t i;
    for (g = 0; g < 3; g++) {
        double sub[N] = {0.0};
        double r2[N] = {0.0};
        size_t n = 0;
        pass_t p;
        for (i = 0; i < N; i++) {
            if (ids[i] == g) {
                sub[n++] = x[i];
            }
        }
        second_pass(sub, n, 0, r2, &p);
        {
            rm_special_summary_values v;
            rm_special_summary_values_get(&q->groups[g], &v);
            if (v.count != p.count || v.failed != p.failed || v.min != p.min || v.max != p.max ||
                !near(v.mean, p.mean) || !near(v.std_dev, p.sd)) {
                return fail("group summary");
            }
        }
    }
    return 0;
}

static int scenario_groups(void) {
    double x[N];
    double out[N];
    uint32_t ids[N];
    part_t q;
    size_t i;
    uint64_t below0 = 0;
    uint64_t below5 = 0;
    uint64_t bins[NB] = {0};
    uint64_t hb = 0;
    uint64_t ha = 0;
    int32_t stat[N];
    const double *cols[1];
    double *outs[1];
    column(x, N, 0);
    for (i = 0; i < N; i++) {
        ids[i] = (uint32_t)((i * 7) % 3);
    }
    cols[0] = x;
    outs[0] = out;
    rm_special_call_batch(erf_id(), N, 1, cols, 1, outs, stat);
    for (i = 0; i < N; i++) {
        if (stat[i] != 0 || !isfinite(out[i])) {
            continue;
        }
        below0 += out[i] < 0.0;
        below5 += out[i] < 0.5;
        if (out[i] < -1.0) {
            hb++;
        } else if (out[i] >= 1.0) {
            ha++;
        } else {
            bins[(size_t)((out[i] + 1.0) / 2.0 * NB)]++;
        }
    }
    part_init(&q, ids, N);
    if (call_part(&q, x, 0, N)) {
        return fail("call");
    }
    if (q.lim[0].below != below0 || q.lim[1].below != below5) {
        return fail("limits");
    }
    if (memcmp(q.bins, bins, sizeof bins) != 0 || q.st.hist_below != hb || q.st.hist_above != ha) {
        return fail("bins");
    }
    return check_groups(&q, x, ids);
}

int main(int argc, char **argv) {
    int bad;
    if (argc != 2) {
        return 2;
    }
    if (!strcmp(argv[1], "summary")) {
        bad = scenario_summary();
    } else if (!strcmp(argv[1], "null")) {
        bad = scenario_null();
    } else if (!strcmp(argv[1], "size")) {
        bad = scenario_size();
    } else if (!strcmp(argv[1], "chunks")) {
        bad = scenario_chunks();
    } else if (!strcmp(argv[1], "merge")) {
        bad = scenario_merge();
    } else if (!strcmp(argv[1], "groups")) {
        bad = scenario_groups();
    } else {
        return 2;
    }
    if (!bad) {
        printf("%s ok\n", argv[1]);
    }
    return bad;
}
