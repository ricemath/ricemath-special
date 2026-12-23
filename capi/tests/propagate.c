/* C99 test of the propagation exports. Usage: propagate <uncertain_reference.tsv>.
 * Prints "propagate ok" and returns 0 when every check holds. */
#define _POSIX_C_SOURCE 200112L
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_special_uncertain.h"
#include "ricemath_special_uncertain.h"

static int failures;

static int same_out(const rm_measured_out *a, const rm_measured_out *b)
{
    return memcmp(&a->value, &b->value, sizeof a->value) == 0
        && memcmp(&a->std_dev, &b->std_dev, sizeof a->std_dev) == 0 && a->note == b->note;
}
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* Layouts: sizes and offsets are frozen. */
typedef char size_m[sizeof(rm_measured) == 16 ? 1 : -1];
typedef char size_o[sizeof(rm_measured_out) == 24 ? 1 : -1];
typedef char size_f[sizeof(rm_measured_f32) == 8 ? 1 : -1];
typedef char size_of[sizeof(rm_measured_out_f32) == 12 ? 1 : -1];

static void layouts(void)
{
    CHECK(offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
    CHECK(offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
    CHECK(offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(offsetof(rm_measured_out_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
}

typedef int32_t (*unary_fn)(const rm_measured *, const double *, rm_measured_out *, double *,
                            rm_special_error_detail *);
typedef int32_t (*plain_fn)(double, double *, rm_special_error_detail *);

static const struct { const char *name; unary_fn prop; plain_fn plain; } UNARY[] = {
    {"gamma", rm_special_gamma_propagate, rm_special_gamma},
    {"ln_gamma", rm_special_ln_gamma_propagate, rm_special_ln_gamma},
    {"digamma", rm_special_digamma_propagate, rm_special_digamma},
    {"trigamma", rm_special_trigamma_propagate, rm_special_trigamma},
    {"erf", rm_special_erf_propagate, rm_special_erf},
    {"erfc", rm_special_erfc_propagate, rm_special_erfc},
    {"erfcx", rm_special_erfcx_propagate, rm_special_erfcx},
    {"dawson", rm_special_dawson_propagate, rm_special_dawson},
    {"erf_inv", rm_special_erf_inv_propagate, rm_special_erf_inv},
    {"erfc_inv", rm_special_erfc_inv_propagate, rm_special_erfc_inv},
};

static int close_to(double got, double want)
{
    return fabs(got - want) <= 1e-9 * fabs(want) + 1e-300;
}

/* Replay the one-input _propagate rows of the reference. */
static void replay(const char *path)
{
    char line[1024];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (!f) { printf("cannot open %s\n", path); failures++; return; }
    while (fgets(line, sizeof line, f)) {
        char *name = strtok(line, "\t");
        char *x = strtok(NULL, "\t");
        char *value = strtok(NULL, "\t");
        char *deriv = strtok(NULL, "\t\n");
        size_t k, len;
        if (!name || name[0] == '#' || !x || !value || !deriv || strchr(x, '|')) continue;
        len = strlen(name);
        if (len < 10 || strcmp(name + len - 10, "_propagate") != 0) continue;
        for (k = 0; k < sizeof UNARY / sizeof UNARY[0]; k++) {
            if (strlen(UNARY[k].name) + 10 != len || strncmp(name, UNARY[k].name, len - 10)) continue;
            {
                rm_measured in; rm_measured_out out; double g = 0, plain = 0, d = strtod(deriv, NULL);
                in.value = strtod(x, NULL);
                in.std_dev = 0.001;
                CHECK(UNARY[k].prop(&in, NULL, &out, &g, NULL) == 0);
                CHECK(UNARY[k].plain(in.value, &plain, NULL) == 0);
                CHECK(memcmp(&plain, &out.value, sizeof plain) == 0);
                CHECK(close_to(g, d));
                if (out.note == 0) CHECK(close_to(out.std_dev, fabs(d) * 0.001));
                in.std_dev = 0.0; /* exact input: gradient is still the derivative */
                CHECK(UNARY[k].prop(&in, NULL, &out, &g, NULL) == 0);
                CHECK(close_to(g, d) && out.std_dev == 0.0);
                rows++;
            }
        }
    }
    fclose(f);
    CHECK(rows >= 40);
}

static void correlation(void)
{
    rm_measured in[2] = {{2.5, 0.1}, {3.5, 0.2}};
    double id[4] = {1, 0, 0, 1}, c[4] = {1, 0.5, 0.5, 1};
    double g0[2], g1[2], g2[2], var;
    rm_measured_out a, b, e;
    CHECK(rm_special_beta_propagate(in, NULL, &a, g0, NULL) == 0);
    CHECK(rm_special_beta_propagate(in, id, &b, g1, NULL) == 0);
    CHECK(same_out(&a, &b) && memcmp(g0, g1, sizeof g0) == 0);
    var = g0[0] * g0[0] * 0.01 + g0[1] * g0[1] * 0.04;
    CHECK(fabs(a.std_dev * a.std_dev - var) <= 1e-12 * var);
    CHECK(rm_special_beta_propagate(in, c, &b, g2, NULL) == 0);
    var += 2 * 0.5 * g2[0] * g2[1] * 0.1 * 0.2;
    CHECK(fabs(b.std_dev * b.std_dev - var) <= 1e-12 * var);
    CHECK(memcmp(&a.value, &b.value, sizeof a.value) == 0);
    CHECK(rm_special_beta_propagate(in, c, &e, NULL, NULL) == 0); /* no gradient */
    CHECK(same_out(&e, &b));
    in[0].std_dev = 0; in[1].std_dev = 0;
    CHECK(rm_special_beta_propagate(in, c, &e, g2, NULL) == 0 && e.std_dev == 0.0);
}

static void fill(void *p, size_t n) { memset(p, 0xA5, n); }

static void errors(void)
{
    rm_measured in[2] = {{2.5, 0.1}, {3.5, 0.2}};
    rm_measured_out out, saved;
    double g[2], gs[2], bad[4] = {1, 2, 2, 1}, inf = 1.0 / 0.0, nan = inf - inf;
    rm_special_error_detail d;
    double sds[3];
    int i;
    fill(&out, sizeof out); fill(g, sizeof g); memcpy(&saved, &out, sizeof out); memcpy(gs, g, sizeof g);
    sds[0] = -1.0; sds[1] = inf; sds[2] = nan;
    for (i = 0; i < 3; i++) {
        in[1].std_dev = sds[i];
        CHECK(rm_special_beta_propagate(in, NULL, &out, g, &d) == 1 + 256 * 2);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(memcmp(&out, &saved, sizeof out) == 0 && memcmp(g, gs, sizeof g) == 0);
    }
    in[1].std_dev = 0.2;
    in[0].value = nan;
    CHECK(rm_special_beta_propagate(in, NULL, &out, g, &d) == 1 + 256 * 1);
    in[0].value = -1.0;
    CHECK(rm_special_beta_propagate(in, NULL, &out, g, &d) == 1 + 256 * 1);
    in[0].value = 2.5;
    CHECK(rm_special_beta_propagate(in, bad, &out, g, &d) == RM_SPECIAL_INVALID_CORRELATION);
    CHECK(rm_special_beta_propagate(NULL, NULL, &out, g, &d) == RM_SPECIAL_NULL_POINTER + 256 * 4);
    CHECK(rm_special_beta_propagate(in, NULL, NULL, g, &d) == RM_SPECIAL_NULL_POINTER + 256 * 3);
    CHECK(memcmp(&out, &saved, sizeof out) == 0 && memcmp(g, gs, sizeof g) == 0);
    {
        /* A jump leaves no usable output: the slope of gamma overflows. */
        rm_measured big = {171.6, 0.01};
        int32_t s = rm_special_gamma_propagate(&big, NULL, &out, g, &d);
        CHECK(s == RM_SPECIAL_UNAVAILABLE || s == RM_SPECIAL_NO_VALUE);
        CHECK(memcmp(&out, &saved, sizeof out) == 0 && memcmp(g, gs, sizeof g) == 0);
    }
}

static void notes(void)
{
    rm_measured p = {0.999, 0.01}, ok = {0.5, 0.01};
    rm_measured abx[3] = {{2.5, 0.01}, {3.5, 0.01}, {0.995, 0.01}};
    rm_measured_out out;
    double g;
    CHECK(rm_special_erf_inv_propagate(&ok, NULL, &out, &g, NULL) == 0 && out.note == 0);
    CHECK(rm_special_erf_inv_propagate(&p, NULL, &out, &g, NULL) == 0);
    CHECK(out.note == RM_SPECIAL_NOTE_NEAR_LIMIT + 256 * 1);
    CHECK(rm_special_beta_inc_propagate(abx, NULL, &out, NULL, NULL) == 0);
    CHECK(out.note == RM_SPECIAL_NOTE_NEAR_LIMIT + 256 * 3);
    CHECK(strlen(rm_special_note_text(0)) > 0);
    CHECK(strstr(rm_special_note_text(out.note), "near_limit") != NULL);
    CHECK(strstr(rm_special_note_text(RM_SPECIAL_NOTE_UNAVAILABLE + 256), "unavailable") != NULL);
}

static void *worker(void *arg)
{
    int i, *bad = arg;
    for (i = 0; i < 2000; i++) {
        rm_measured in = {0.5 + 0.0001 * (i % 100), 0.01};
        rm_measured_out out;
        double g;
        if (rm_special_erf_propagate(&in, NULL, &out, &g, NULL) != 0 || out.note != 0) *bad += 1;
        if (strcmp(rm_special_note_text(1 + 256), rm_special_note_text(1)) != 0) *bad += 1;
        if (rm_special_note_text(2) != rm_special_note_text(2 + 256)) *bad += 1;
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0}, i;
    for (i = 0; i < 4; i++) CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0);
    for (i = 0; i < 4; i++) { pthread_join(t[i], NULL); CHECK(bad[i] == 0); }
}

int main(int argc, char **argv)
{
    layouts();
    if (argc > 1) replay(argv[1]);
    correlation();
    errors();
    notes();
    threads();
    if (failures) return 1;
    puts("propagate ok");
    return 0;
}
